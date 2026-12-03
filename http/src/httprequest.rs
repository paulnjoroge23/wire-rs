use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum Method {
    GET,
    POST,
    Uninitialized,
}

#[derive(Debug, PartialEq)]
pub enum Version {
    V1_1,
    V2_0,
    Uninitialized,
}

#[derive(Debug, PartialEq)]
pub enum Recource {
    Path(String),
}

#[derive(Debug, PartialEq)]
pub struct HttpRequest {
    pub method: Method,
    pub version: Version,
    pub recource: Recource,
    pub headers: HashMap<String, String>,
    pub msg_body: String,
}

impl From<&str> for Method {
    fn from(s: &str) -> Method {
        match s {
            "GET" => Method::GET,
            "POST" => Method::POST,
            _ => Method::Uninitialized,
        }
    }
}

impl From<&str> for Version {
    fn from(s: &str) -> Version {
        match s {
            "HTTP/1.1" => Version::V1_1,
            _ => Version::Uninitialized,
        }
    }
}

impl From<String> for HttpRequest {
    fn from(req: String) -> Self {
        let mut parsed_method = Method::uninitialized;
        let mut parsed_version = Version::V1_1;
        let mut parsed_recource = Recource::Path("".to_string());
        let mut parsed_headers = HashMap::new();
        let mut parsed_msg_body = "";

        // Read each line for incoming request
        for line in req.lines() {
            // If line is request line call the function
            process_req_line();
            if line.contains("HTTP") {
                let (method, recource, version) = process_req_line(line);
                parsed_method = method;
                parsed_version = version;
                parsed_recource = recource;
                // If line read is header line call this function
                process_header_line();
            } else if line.contains(":") {
                let (key, value) = process_header_line(line);
                parsed_headers.insert(key, value);
                // If it is blank do nothing
            } else if line.len() == 0 {
                // Do nothing ,treat as message body
            } else {
                parsed_msg_body = line;
            }
        }
        //Parse the incoming http request to the struct
        HttpRequest {
            method: parsed_method,
            version: parsed_version,
            recource: parsed_recource,
            headers: parsed_headers,
            msg_body: parsed_msg_body.to_string()-,
        }
    }
fn process_req_line(s: &str) -> (Method, Recource, Version) {
//Parse the request line into individual chunks by whitespaces

    let mut words = s.split_whitespace();

    //Extract HTTP method from the words part of request line
    let method  = words.next.unwrap();
    //Extract the recource (URI/URL) from the second part of the request line
    let  recource = words.next.unwrap();
    //Extract the HTTP version from third part of request line 
    let  line = words.next.unwrap();


    (
method.into,
Recource::Path(recource.to_string()),
version.into(),
)
}

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_method_into() {
        let m: Method = "GET".into();
        assert_eq!(m, Method::GET);
    }

    #[test]
    fn test_version_into() {
        let v: Version = "HTTP/1.1".into();
        assert_eq!(v, Version::V1_1);
    }

    //#[test]
    //fn http_request_into() {
    //}
}
